use crate::ids::PRIMAL_WITCHSTALKER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Primal Witchstalker: Menace (This creature can't be blocked except by two or more creatures.) When this creature enters, mill four cards. When you do, return target land card from your graveyard to the battlefield tapped. (To mill four cards, put the top four cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRIMAL_WITCHSTALKER, "Primal Witchstalker", "{1}{B}{G}", &["Wolf"], 2, 1)
        .with_keywords(&[Menace])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                },
                // Rule 603.12: "when you do" is a reflexive trigger.
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .with_type(CardType::Land),
                    )],
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    }),
                },
            ]))
            .with_text("When this creature enters, mill four cards. When you do, return target land card from your graveyard to the battlefield tapped."),
        )
}
