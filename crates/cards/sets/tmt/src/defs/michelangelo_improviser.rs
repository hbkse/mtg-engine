use crate::ids::MICHELANGELO_IMPROVISER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, Together};

// Michelangelo, Improviser: Sneak {2}{G}{G} (You may cast this spell for {2}{G}{G} if you also return an unblocked attacker you control to hand during the declare blockers step. He enters tapped and attacking.)
// Whenever Michelangelo deals combat damage to a player, you may put a creature card and/or a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MICHELANGELO_IMPROVISER,
        "Michelangelo, Improviser",
        "{3}{G}",
        &["Mutant", "Ninja", "Turtle"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::sneak("{2}{G}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: 2,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                // "a creature card and/or a land card": at most one of each.
                together: vec![Together::EachMatchesADifferent(vec![
                    ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    ObjectFilter::card_in_hand().with_type(CardType::Land),
                ])],
            },
        )
        .with_text("Whenever Michelangelo deals combat damage to a player, you may put a creature card and/or a land card from your hand onto the battlefield."),
    )
}
