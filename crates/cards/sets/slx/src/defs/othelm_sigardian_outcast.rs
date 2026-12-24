use crate::helpers::*;
use crate::ids::OTHELM_SIGARDIAN_OUTCAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Othelm, Sigardian Outcast: {2}, {T}: Choose target creature card in your graveyard that was put there from the battlefield this turn. Return it to the battlefield tapped.
// Partner—Friends forever (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OTHELM_SIGARDIAN_OUTCAST, "Othelm, Sigardian Outcast", "{1}{G}{W}", &["Human"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().put_into_graveyard_from_battlefield_this_turn(),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("{2}, {T}: Choose target creature card in your graveyard that was put there from the battlefield this turn. Return it to the battlefield tapped."),
        )
}
