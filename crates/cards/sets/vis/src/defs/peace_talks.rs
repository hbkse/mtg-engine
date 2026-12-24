use crate::ids::PEACE_TALKS;
use mtg_engine_core::ability::{Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Peace Talks: This turn and next turn, creatures can't attack, and players and permanents can't be the targets of spells or activated abilities.
pub fn card() -> CardDefinition {
    // Rule 611.2c: these change the rules of the game, for creatures that come later too.
    let lasting = |rule| Effect::ForAsLongAs {
        condition: ForAsLongAs::ThisTurnAndNextTurn,
        effect: Box::new(Effect::player_gets(PlayerRef::Controller, rule)),
    };
    CardDefinition::sorcery(PEACE_TALKS, "Peace Talks", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            lasting(StaticAbility::Restriction {
                filter: ObjectFilter::creature(),
                restriction: Restriction::CantAttack,
            }),
            lasting(StaticAbility::NotTargetedBySpellsOrActivatedAbilities {
                what: ObjectFilter::permanent(),
                players: Some(Who::Any),
            }),
        ]),
    )
}
