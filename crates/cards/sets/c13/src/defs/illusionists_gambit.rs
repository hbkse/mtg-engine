use crate::ids::ILLUSIONISTS_GAMBIT;
use mtg_engine_core::ability::{Ability, Restriction, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Illusionist's Gambit: Cast this spell only during the declare blockers step on an opponent's turn.
// Remove all attacking creatures from combat and untap them. After this phase, there is an additional combat phase. Each of those creatures attacks that combat if able. They can't attack you or planeswalkers you control that combat.
pub fn card() -> CardDefinition {
    let those = || Objects::named("attackers");
    CardDefinition::instant(ILLUSIONISTS_GAMBIT, "Illusionist's Gambit", "{2}{U}{U}")
        .with_ability(Ability::CastOnly(Condition::All(vec![
            Condition::DuringStep(Step::DeclareBlockers),
            Condition::Not(Box::new(Condition::YourTurn)),
        ])))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::call(
                    "attackers",
                    Objects::Matching(ObjectFilter::creature().attacking()),
                ),
                Effect::RemoveFromCombat(those()),
                Effect::Untap(those()),
                Effect::additional_combat_phase(),
                // Rules 508.1c-d: what "that combat" requires of them and
                // forbids them, in no other combat phase.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::DuringAddedCombatPhase,
                    effect: Box::new(Effect::seq(vec![
                        Effect::restrict(those(), Restriction::AttacksEachCombatIfAble),
                        Effect::restrict(
                            those(),
                            Restriction::cant_attack_player_or_planeswalkers(Who::You),
                        ),
                    ])),
                },
            ]),
        )
}
