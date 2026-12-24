use crate::helpers::*;
use crate::ids::ROON_OF_THE_HIDDEN_REALM;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roon of the Hidden Realm: Vigilance, trample
// {2}, {T}: Exile another target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROON_OF_THE_HIDDEN_REALM,
        "Roon of the Hidden Realm",
        "{2}{G}{W}{U}",
        &["Rhino", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the exiled card, fixed now.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("{2}, {T}: Exile another target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
