use crate::ids::PERIGEE_BECKONER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Perigee Beckoner: When this creature enters, until end of turn, another target creature you control gets +2/+0 and gains "When this creature dies, return it to the battlefield tapped under its owner's control."
// Warp {1}{B} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERIGEE_BECKONER,
        "Perigee Beckoner",
        "{4}{B}",
        &["Horror"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().other()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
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
            ]),
        )
        .with_text("When this creature enters, until end of turn, another target creature you control gets +2/+0 and gains \"When this creature dies, return it to the battlefield tapped under its owner's control.\""),
    )
    .with_ability(Ability::warp("{1}{B}"))
}
