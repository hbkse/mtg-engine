use crate::helpers::*;
use crate::ids::LIONHEART_GLIMMER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Lionheart Glimmer: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Whenever you attack, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIONHEART_GLIMMER,
        "Lionheart Glimmer",
        "{3}{W}{W}",
        &["Cat", "Glimmer"],
        2,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you attack, creatures you control get +1/+1 until end of turn."),
    )
}
