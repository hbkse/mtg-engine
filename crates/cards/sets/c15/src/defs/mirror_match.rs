use crate::ids::MIRROR_MATCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Mirror Match: Cast this spell only during the declare blockers step.
// For each creature attacking you or a planeswalker you control, create a token that's a copy of that creature and that's blocking that creature. Exile those tokens at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIRROR_MATCH, "Mirror Match", "{4}{U}{U}")
        .with_ability(Ability::CastOnly(Condition::DuringStep(
            Step::DeclareBlockers,
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    of: Objects::Matching(
                        ObjectFilter::creature().attacking_you_or_your_planeswalker(),
                    ),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
                    attached_to: None,
                }
                .named("created"),
                // Rule 509.4: each blocks the creature it's a copy of.
                Effect::ForEachObject {
                    what: Objects::named("created"),
                    effect: Box::new(Effect::PutIntoCombatBlocking {
                        what: Objects::Affected,
                        attacker: Objects::CopiedBy(Box::new(Objects::Affected)),
                    }),
                },
                Effect::delayed(
                    DelayedAt::EndOfCombat,
                    Effect::exile(Objects::named("created")),
                ),
            ]),
        )
}
