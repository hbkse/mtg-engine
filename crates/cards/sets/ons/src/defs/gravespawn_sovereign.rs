use crate::helpers::*;
use crate::ids::GRAVESPAWN_SOVEREIGN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gravespawn Sovereign: Tap five untapped Zombies you control: Put target creature card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVESPAWN_SOVEREIGN,
        "Gravespawn Sovereign",
        "{4}{B}{B}",
        &["Zombie"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Zombie").you_control(), 5)],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Tap five untapped Zombies you control: Put target creature card from a graveyard onto the battlefield under your control."),
    )
}
