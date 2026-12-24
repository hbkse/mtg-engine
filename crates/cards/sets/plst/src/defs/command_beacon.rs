use crate::ids::COMMAND_BEACON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Command Beacon: {T}: Add {C}.
// {T}, Sacrifice this land: Put your commander into your hand from the command zone.
pub fn card() -> CardDefinition {
    CardDefinition::land(COMMAND_BEACON, "Command Beacon")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                // Rule 903.3: of two commanders, one of your choice (the
                // ruling).
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::in_zone(FilterZone::Command)
                            .commander()
                            .you_own(),
                        1,
                    )
                    .named("commander"),
                    Effect::ReturnToHand(Objects::named("commander")),
                ]),
            )
            .with_text("{T}, Sacrifice this land: Put your commander into your hand from the command zone."),
        )
}
