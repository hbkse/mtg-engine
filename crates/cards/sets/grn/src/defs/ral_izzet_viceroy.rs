use crate::helpers::*;
use crate::ids::RAL_IZZET_VICEROY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ral, Izzet Viceroy: +1: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard.
// −3: Ral deals damage to target creature equal to the total number of instant and sorcery cards you own in exile and in your graveyard.
// −8: You get an emblem with "Whenever you cast an instant or sorcery spell, this emblem deals 4 damage to any target and you draw two cards."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        RAL_IZZET_VICEROY,
        "Ral, Izzet Viceroy",
        "{3}{U}{R}",
        "Ral",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
        .with_text("+1: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: izzet_spell_cards_you_own(),
            },
        )
        .with_text("−3: Ral deals damage to target creature equal to the total number of instant and sorcery cards you own in exile and in your graveyard."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    you_cast_instant_or_sorcery(),
                    vec![TargetSpec::any_target()],
                    Effect::seq(vec![Effect::damage(4, 0), Effect::draw(2)]),
                )
                .with_text("Whenever you cast an instant or sorcery spell, this emblem deals 4 damage to any target and you draw two cards.")],
            },
        )
        .with_text("−8: You get an emblem with \"Whenever you cast an instant or sorcery spell, this emblem deals 4 damage to any target and you draw two cards.\""),
    )
}
