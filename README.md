# IMU Tracker ros2rust

This is a ROS 2 package intended to show the ros2rust version of three nodes:

- `counter`: a simple publisher that publishes a count from 0 once per second.
- `imu_summer`: a subscriber that listens on the `/imu` topic for IMU messages, then sums up the x component of the angular velocity from that message.
- `mult_floats`: a service that multiplies two floats together based on a custom service definition.

The three nodes show publishing, subscribing, and service calls in ROS 2, including with custom messages. The purpose is to demonstrate how to build a few basic nodes with ros2rust, but also to provide a direct comparison to the same nodes written with `roslibrust`, available at [https://github.com/mikelikesrobots/imu_tracker_roslibrust](https://github.com/mikelikesrobots/imu_tracker_roslibrust).

## Setup

This package should be checked out as part of a ROS 2 workspace and relies on `ros2rust`. For full setup instructions for `ros2rust`, see the [ROS 2 Rust documentation](https://github.com/ros2-rust/ros2_rust/blob/main/README.md). This is a minimal set of instructions to get the node up and running, assuming you are using ROS 2 Jazzy:

```bash
# Install Rust, e.g. as described in https://rustup.rs/
# Install ROS 2 as described in https://docs.ros.org/en/humble/Installation.html
# Assuming you installed the minimal version of ROS 2, you need these additional packages:
sudo apt install -y git libclang-dev python3-pip python3-vcstool # libclang-dev is required by bindgen
# Install these plugins for cargo and colcon:
pip install git+https://github.com/colcon/colcon-cargo.git
pip install git+https://github.com/colcon/colcon-ros-cargo.git

mkdir -p ros2rust_ws/src && cd ros2rust_ws
git clone https://github.com/ros2-rust/ros2_rust.git src/ros2_rust
vcs import src < src/ros2_rust/ros2_rust_humble.repos
rosdep install -r --from-paths . --ignore-src -y

git clone https://github.com/mikelikesrobots/imu_tracker_ros2rust.git src/imu_tracker_ros2rust
vcs import src/imu_tracker_ros2rust/imu_tracker_ros2rust.repos

colcon build
source install/setup.bash
```

After first build, you can either use `colcon` to build:

```bash
colcon build --packages-select imu_tracker_ros2rust
```

Or use `cargo`, which is Rust's build tool:

```bash
cd src/imu_tracker_ros2rust && cargo build
```

## Running the Node

To run the node, either use ROS 2 or Cargo to run the node as follows:

```bash
# ROS 2
ros2 run imu_tracker_ros2rust imu_tracker_ros2rust
# Cargo
cd src/imu_tracker_ros2rust
cargo run
```

This will print out that the nodes have started:

```bash
Counting node has started!
counter: Published 0
IMU summing node has started!
Float multiplying service has started!
```

## Interact with the Nodes

### View the Published Count

For the count publishing, open another terminal and execute:

```bash
cd ros2rust_ws
source install/setup.bash
ros2 topic echo /example_counter
```

This will start to print out numbers, e.g.

```bash
---
data: 40
---
data: 41
---
data: 42
---
```

### Call the Float Multiplication Service

For the float multiplication service, open another terminal and execute:

```bash
cd ros2rust_ws
source install/setup.bash
ros2 service call /mult_floats mult_msgs/MultFloats "{x: 2.5, y: 4.0}"
```

This will result in the following:

```bash
waiting for service to become available...
requester: making request: mult_msgs.srv.MultFloats_Request(x=2.5, y=4.0)

response:
mult_msgs.srv.MultFloats_Response(result=10.0)
```

As 2.5 * 4.0 = 10.0, our service has calculated the result successfully. This also shows that custom messages can be used with the node.

### See the IMU sum increase

The setup for this is a little more complex as it uses the Turtlebot Gazebo simulation (although you can publish your own IMU messages if you prefer).

To install the simulations, execute:

```bash
sudo apt install -y ros-jazzy-turtlebot3-simulations
```

You should then be able to run the simulation by executing:

```bash
export TURTLEBOT3_MODEL=waffle_pi
ros2 launch turtlebot3_gazebo turtlebot3_world.launch.py
```

This will start producing IMU data. The IMU summing node should receive the data and start to sum the x values of the angular velocity:

```bash
Got x: 0.00016605295940326384, sum: 0.0013029570806488157
Got x: -0.00010373969315866868, sum: 0.001199217387490147
Got x: -0.00007269928155955913, sum: 0.0011265181059305878
Got x: 0.00002150106849010582, sum: 0.0011480191744206937
Got x: -0.0004081654500772328, sum: 0.0007398537243434609
Got x: 0.000375131405007245, sum: 0.001114985129350706
Got x: 0.00020263544247801625, sum: 0.0013176205718287222
Got x: 0.0002873354535022987, sum: 0.001604956025331021
Got x: -0.00023864045717770534, sum: 0.0013663155681533155
Got x: -0.000059679387952645265, sum: 0.0013066361802006703
```
