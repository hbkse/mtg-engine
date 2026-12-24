use crate::ids::BENALISH_SLEEPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Benalish Sleeper: Kicker {B} (You may pay an additional {B} as you cast this spell.)
// When this creature enters, if it was kicked, each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_SLEEPER,
        "Benalish Sleeper",
        "{1}{W}",
        &["Phyrexian", "Human", "Soldier"],
        3,
        1,
    )
    .with_ability(Ability::kicker("{B}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            // Rule 101.4: each player chooses, then all sacrifice at once.
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters, if it was kicked, each player sacrifices a creature of their choice."),
    )
}
