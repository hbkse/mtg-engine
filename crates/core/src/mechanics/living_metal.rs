//! Living metal (rule 702.161): "During your turn, this permanent is an
//! artifact creature in addition to its other types" (702.161a). A static
//! ability built from existing primitives: it adds the types while it's its
//! controller's turn (613.1d); the permanent keeps its printed power and
//! toughness (208.3).

use crate::ability::{Ability, StaticAbility};
use crate::card::CardType;
use crate::effect::{CharacteristicChanges, Condition};
use crate::target::ObjectFilter;

impl Ability {
    /// Living metal (rule 702.161a).
    pub fn living_metal() -> Ability {
        Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Artifact, CardType::Creature],
                    ..Default::default()
                },
            },
        )
    }
}
