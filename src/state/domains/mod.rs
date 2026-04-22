/// Shared macros for domain implementation.
#[macro_use]
pub mod macros;
/// Support for the binary sensor domain.
pub mod binary_sensor;
/// Support for the climate (HVAC) domain.
pub mod climate;
/// Core domain entity and attribute traits.
pub mod domain;
/// Support for the fan domain.
pub mod fan;
/// Support for the input boolean domain.
pub mod input_boolean;
/// Support for the input number domain.
pub mod input_number;
/// Support for the input select domain.
pub mod input_select;
/// Support for the input text domain.
pub mod input_text;
/// Support for the light domain.
pub mod light;
/// Support for the lock domain.
pub mod lock;
/// Support for the notification domain.
pub mod notify;
/// Support for the person (presence) domain.
pub mod person;
/// Support for the select domain.
pub mod select;
/// Support for the sensor domain.
pub mod sensor;
/// Support for the sun domain.
pub mod sun;
/// Support for the switch domain.
pub mod switch;
/// Support for the weather domain.
pub mod weather;
/// Support for the zone domain.
pub mod zone;
/// Support for the schedule domain.
pub mod schedule;

pub use binary_sensor::{BinarySensorAttributes, BinarySensorEntity, BinarySensorState};
pub use climate::{ClimateAttributes, ClimateEntity, ClimateServices, HvacAction, HvacMode};
pub use fan::{FanAttributes, FanDirection, FanEntity, FanServices};
pub use input_boolean::{InputBooleanAttributes, InputBooleanEntity, InputBooleanServices, InputBooleanState};
pub use input_number::{InputNumberAttributes, InputNumberEntity, InputNumberServices};
pub use input_select::{InputSelectAttributes, InputSelectEntity, InputSelectServices};
pub use input_text::{InputTextAttributes, InputTextEntity, InputTextServices};
pub use light::{ColorMode, LightAttributes, LightEntity, LightServices};
pub use lock::{LockAttributes, LockEntity, LockServices, LockState};
pub use notify::{NotifyMessage, NotifyServices};
pub use person::{PersonAttributes, PersonEntity, PersonState};
pub use select::{SelectAttributes, SelectEntity, SelectServices};
pub use sensor::{
    SensorAttributes, SensorDeviceClass, SensorEntity, SensorState, SensorStateClass,
};
pub use sun::{SunAttributes, SunEntity, SunState};
pub use switch::{SwitchAttributes, SwitchEntity, SwitchServices, SwitchState};
pub use weather::{WeatherAttributes, WeatherCondition, WeatherEntity, WeatherServices};
pub use zone::{ZoneAttributes, ZoneEntity};
pub use schedule::{ScheduleAttributes, ScheduleEntity, ScheduleState};
