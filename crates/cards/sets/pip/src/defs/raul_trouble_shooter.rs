use crate::ids::RAUL_TROUBLE_SHOOTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Raul, Trouble Shooter: Once during each of your turns, you may cast a spell from among cards in your graveyard that were milled this turn.
// {T}: Each player mills a card. (They each put the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAUL_TROUBLE_SHOOTER,
        "Raul, Trouble Shooter",
        "{1}{U}{B}",
        &["Zombie", "Mutant", "Rogue"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .events_this_turn(
                EventFilter::milled(Who::Any, ObjectFilter::in_zone(FilterZone::Any)),
                EventRole::Object,
            ),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{T}: Each player mills a card."),
    )
}
