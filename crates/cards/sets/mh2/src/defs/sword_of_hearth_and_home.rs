use crate::helpers::*;
use crate::ids::SWORD_OF_HEARTH_AND_HOME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sword of Hearth and Home: Equipped creature gets +2/+2 and has protection from green and from white.
// Whenever equipped creature deals combat damage to a player, exile up to one target creature you own, then search your library for a basic land card. Put both cards onto the battlefield under your control, then shuffle.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SWORD_OF_HEARTH_AND_HOME, "Sword of Hearth and Home", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(have(ObjectFilter::attached(), protection_from(Color::Green)))
        .with_ability(have(ObjectFilter::attached(), protection_from(Color::White)))
        .with_ability(
            Ability::triggered(
                equipped_hits_player(),
                vec![TargetSpec::object(ObjectFilter::creature().you_own()).optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("both"),
                    Effect::Search {
                        filter: ObjectFilter::basic_land_card_in_library(),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Stay,
                        shuffle: false,
                    }
                    .joining("both"),
                    // Ruling: the land and the creature enter at the same time.
                    Effect::put_onto_battlefield(Objects::named("both")),
                    Effect::Shuffle {
                        player: PlayerRef::Controller,
                    },
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, exile up to one target creature you own, then search your library for a basic land card. Put both cards onto the battlefield under your control, then shuffle."),
        )
        .with_ability(Ability::equip("{2}"))
}
