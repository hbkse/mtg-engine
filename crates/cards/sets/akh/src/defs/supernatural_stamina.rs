use crate::ids::SUPERNATURAL_STAMINA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Supernatural Stamina: Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to the battlefield tapped under its owner's control."
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUPERNATURAL_STAMINA, "Supernatural Stamina", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::dies(ObjectFilter::attached_self()),
                    vec![],
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    },
                )
                .with_text("When this creature dies, return it to the battlefield tapped under its owner's control."),
            ),
        ]),
    )
}
