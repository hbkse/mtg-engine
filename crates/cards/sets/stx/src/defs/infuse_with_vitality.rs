use crate::ids::INFUSE_WITH_VITALITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Infuse with Vitality: Until end of turn, target creature gains deathtouch and "When this creature dies, return it to the battlefield tapped under its owner's control."
// You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INFUSE_WITH_VITALITY, "Infuse with Vitality", "{B}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::when_dies(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                })
                .with_text("When this creature dies, return it to the battlefield tapped under its owner's control."),
            ),
            Effect::gain_life(2),
        ]),
    )
}
