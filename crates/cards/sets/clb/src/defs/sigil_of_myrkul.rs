use crate::helpers::*;
use crate::ids::SIGIL_OF_MYRKUL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Sigil of Myrkul: At the beginning of combat on your turn, mill a card. When you do, if there are four or more creature cards in your graveyard, put a +1/+1 counter on target creature you control and it gains deathtouch until end of turn. (To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    let four_creatures = || Condition::AmountAtLeast {
        amount: count(creature_card_in_your_graveyard()),
        n: 4,
    };
    CardDefinition::enchantment(SIGIL_OF_MYRKUL, "Sigil of Myrkul", "{2}{B}").with_ability(
    Ability::triggered(
        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            }
            .named("milled"),
            // Rules 603.12, 603.4: a reflexive trigger with an intervening
            // "if", checked as it triggers and as it resolves.
            Effect::when(
                Condition::All(vec![
                    Condition::AmountAtLeast {
                        amount: Amount::named("milled"),
                        n: 1,
                    },
                    four_creatures(),
                ]),
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature().you_control()],
                    effect: Box::new(Effect::when(
                        four_creatures(),
                        Effect::seq(vec![
                            plus_counter(0),
                            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                        ]),
                    )),
                },
            ),
        ]),
    )
    .with_text("At the beginning of combat on your turn, mill a card. When you do, if there are four or more creature cards in your graveyard, put a +1/+1 counter on target creature you control and it gains deathtouch until end of turn."),
)
}
