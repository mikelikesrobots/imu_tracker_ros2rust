use mult_msgs::srv::*;
use rclrs::*;
use sensor_msgs::msg::Imu as ImuMsg;
use std::sync::{Arc, Mutex};
use std_msgs::msg::Int16 as Int16Msg;

struct CounterNode {
    _node: Arc<rclrs::NodeState>,
    publisher: Arc<rclrs::PublisherState<Int16Msg>>,
    data: Arc<Mutex<i16>>,
}

impl CounterNode {
    fn new(executor: &rclrs::Executor) -> Result<Self, rclrs::RclrsError> {
        let node = executor.create_node("counter")?;
        let data = Arc::new(Mutex::new(0i16));
        let publisher = node.create_publisher::<Int16Msg>("example_counter")?;
        Ok(Self {
            _node: node,
            publisher,
            data,
        })
    }

    fn start(self) {
        std::thread::spawn(move || -> Result<(), rclrs::RclrsError> {
            loop {
                self.publisher.publish(&Int16Msg {
                    data: *self.data.lock().unwrap(),
                })?;
                println!("counter: Published {}", *self.data.lock().unwrap());
                *self.data.lock().unwrap() += 1;
                std::thread::sleep(std::time::Duration::from_millis(1000));
            }
        });
    }
}

struct SumData {
    sum: f64,
}

struct ImuSummerNode {
    #[allow(unused)]
    subscription: WorkerSubscription<ImuMsg, SumData>,
}

impl ImuSummerNode {
    fn new(executor: &rclrs::Executor) -> Result<Self, rclrs::RclrsError> {
        let node = executor.create_node("imu_summer")?;
        let worker = node.create_worker::<SumData>(SumData { sum: 0.0 });
        let subscription =
            worker.create_subscription("/imu", |data: &mut SumData, msg: ImuMsg| {
                data.sum += msg.angular_velocity.x;
                println!("Got x: {}, sum: {}", msg.angular_velocity.x, data.sum);
            })?;

        Ok(Self { subscription })
    }
}

struct MultFloatsNode {
    service: Arc<ServiceState<MultFloats, Arc<NodeState>>>,
}

impl MultFloatsNode {
    fn new(executor: &rclrs::Executor) -> Result<Self, rclrs::RclrsError> {
        let node = executor.create_node("mult_floats")?;
        let service =
            node.create_service::<MultFloats, _>("mult_floats", Self::handle_mult_floats)?;
        Ok(Self { service })
    }

    fn handle_mult_floats(request: MultFloats_Request, _info: ServiceInfo) -> MultFloats_Response {
        println!("Received request: {:?}", request);
        let result = request.x * request.y;
        println!("Responding with result: {}", result);
        MultFloats_Response { result }
    }
}

fn main() -> Result<(), rclrs::RclrsError> {
    let mut executor = rclrs::Context::default_from_env()?.create_basic_executor();

    let counter = CounterNode::new(&executor)?;
    counter.start();
    println!("Counting node has started!");

    let _imu_summer = ImuSummerNode::new(&executor)?;
    println!("IMU summing node has started!");

    let _float_multiplier = MultFloatsNode::new(&executor);
    println!("Float multiplying service has started!");

    executor.spin(rclrs::SpinOptions::default()).first_error()?;
    Ok(())
}
