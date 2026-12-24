use crate::helpers::*;
use crate::ids::THE_SCARAB_GOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// The Scarab God: At the beginning of your upkeep, each opponent loses X life and you scry X, where X is the number of Zombies you control.
// {2}{U}{B}: Exile target creature card from a graveyard. Create a token that's a copy of it, except it's a 4/4 black Zombie.
// When The Scarab God dies, return it to its owner's hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_SCARAB_GOD, "The Scarab God", "{3}{U}{B}", &["God"], 5, 5).legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: count(ObjectFilter::permanent().subtype("Zombie").you_control()),
                },
                Effect::scry(count(ObjectFilter::permanent().subtype("Zombie").you_control())),
            ]),
        )
        .with_text("At the beginning of your upkeep, each opponent loses X life and you scry X, where X is the number of Zombies you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{B}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature))],
            Effect::seq(vec![
                // Rule 707.9b: not "in addition": the Zombie type replaces the types.
                Effect::exile(Objects::Target(0)).named("exiled"),
                token_copy(
                    Objects::named("exiled"),
                    CopyExceptions {
                        power_toughness: Some((4, 4)),
                        set_colors: Some(vec![Color::Black]),
                        set_subtypes: Some(vec!["Zombie".into()]),
                        ..Default::default()
                    },
                ),
            ]),
        )
        .with_text("{2}{U}{B}: Exile target creature card from a graveyard. Create a token that's a copy of it, except it's a 4/4 black Zombie."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            at_next_end_step(Effect::ReturnToHand(Objects::Triggering)),
        )
        .with_text("When The Scarab God dies, return it to its owner's hand at the beginning of the next end step."),
    )
}
