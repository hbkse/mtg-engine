use crate::ids::GUSTCLOAK_CAVALIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gustcloak Cavalier: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// Whenever this creature attacks, you may tap target creature.
// Whenever this creature becomes blocked, you may untap this creature and remove it from combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUSTCLOAK_CAVALIER, "Gustcloak Cavalier", "{3}{W}{W}", &["Human", "Knight"], 2, 2)
        .with_ability(Ability::flanking())
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::Tap(Objects::Target(0))),
                },
            )
            .with_text("Whenever this creature attacks, you may tap target creature."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 509.3c: once, when it becomes blocked.
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Untap(Objects::This),
                        Effect::RemoveFromCombat(Objects::This),
                    ])),
                },
            )
            .with_text("Whenever this creature becomes blocked, you may untap this creature and remove it from combat."),
        )
}
