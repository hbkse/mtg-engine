use crate::ids::GATEKEEPER_OF_MALAKIR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gatekeeper of Malakir: Kicker {B}. When this creature enters, if it was kicked, target player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GATEKEEPER_OF_MALAKIR,
        "Gatekeeper of Malakir",
        "{B}{B}",
        &["Vampire", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{B}"))
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::Kicked,
        vec![TargetSpec::player()],
        Effect::PlayerSacrifices {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::creature().you_control(),
            count: mtg_engine_core::effect::Amount::Fixed(1),
        },
    ).with_text("When this creature enters, if it was kicked, target player sacrifices a creature of their choice."))
}
