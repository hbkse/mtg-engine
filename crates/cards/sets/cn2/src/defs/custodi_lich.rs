use crate::ids::CUSTODI_LICH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Custodi Lich: When this creature enters, you become the monarch.
// Whenever you become the monarch, target player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUSTODI_LICH,
        "Custodi Lich",
        "{3}{B}{B}",
        &["Zombie", "Cleric"],
        4,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monarch(Who::You),
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever you become the monarch, target player sacrifices a creature of their choice.",
        ),
    )
}
