use crate::helpers::*;
use crate::ids::OJUTAI_EXEMPLARS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ojutai Exemplars: Whenever you cast a noncreature spell, choose one —
// • Tap target creature.
// • This creature gains first strike and lifelink until end of turn.
// • Exile this creature, then return it to the battlefield tapped under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OJUTAI_EXEMPLARS,
        "Ojutai Exemplars",
        "{2}{W}{W}",
        &["Human", "Monk"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::casts(Who::You, noncreature_spell()),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                        Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                    ]),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::exile(Objects::This).named("exiled"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        },
                    ]),
                ),
            ],
            false,
        )
        .with_text("Whenever you cast a noncreature spell, choose one —\n• Tap target creature.\n• This creature gains first strike and lifelink until end of turn.\n• Exile this creature, then return it to the battlefield tapped under its owner's control."),
    )
}
