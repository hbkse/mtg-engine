use crate::helpers::*;
use crate::ids::SUMMON_GOOD_KING_MOG_XII;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Summon: Good King Mog XII: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Create two 1/2 white Moogle creature tokens with lifelink.
// II, III — Whenever you cast a noncreature spell this turn, create a token that's a copy of a non-Saga token you control.
// IV — Put two +1/+1 counters on each other Moogle you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        SUMMON_GOOD_KING_MOG_XII,
        "Summon: Good King Mog XII",
        "{4}{W}",
    )
    .also_type(CardType::Creature)
    .with_subtypes(&["Saga", "Moogle"])
    .with_pt(4, 4)
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::create_tokens(token("fic", token_ids::MOOGLE), 2),
        )
        .with_text("I — Create two 1/2 white Moogle creature tokens with lifelink."),
    )
    .with_ability(
        Ability::chapter(
            &[2, 3],
            vec![],
            // Rule 603.7b: a delayed triggered ability, once per spell.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                    Who::You,
                    noncreature_spell(),
                ))),
                Effect::seq(vec![
                    // Rule 608.2d: chosen as it resolves, not targeted.
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent()
                            .token(true)
                            .you_control()
                            .not_subtype("Saga"),
                        1,
                    )
                    .named("chosen"),
                    token_copy(Objects::named("chosen"), CopyExceptions::default()),
                ]),
            ),
        )
        .with_text("II, III — Whenever you cast a noncreature spell this turn, create a token that's a copy of a non-Saga token you control."),
    )
    .with_ability(
        Ability::chapter(
            &[4],
            vec![],
            plus_one(
                Objects::Matching(ObjectFilter::permanent().subtype("Moogle").other().you_control()),
                2,
            ),
        )
        .with_text("IV — Put two +1/+1 counters on each other Moogle you control."),
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
}
