use crate::ids::PRESUMED_DEAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Presumed Dead: Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to the battlefield under its owner's control and suspect it." (A suspected creature has menace and can't block.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRESUMED_DEAD, "Presumed Dead", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::this_dies(),
                    vec![],
                    Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::This,
                            owner_controls: true,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        }.named("entered"),
                        Effect::suspect(Objects::named("entered")),
                    ]),
                )
                .with_text("When this creature dies, return it to the battlefield under its owner's control and suspect it."),
            ),
        ]),
    )
}
