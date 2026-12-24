use crate::helpers::*;
use crate::ids::THE_UNLUCKIEST_PLANESWALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaRider};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// The Unluckiest Planeswalker: Rulebreaker — A deck with this commander can have Aura cards of any color identity and any basic land cards.
// +1: Add one mana of any color. When you spend this mana to cast an Aura spell this turn, create a 1/1 red Gremlin creature token.
// −3: Discard your hand, then draw cards equal to twice the number of Auras you control. For each Aura attached to you, attach it to an opponent of your choice.
// The Unluckiest Planeswalker can be your commander.
// No game here has a commander (rule 903.3), so Rulebreaker and "can be your commander" do nothing.
pub fn card() -> CardDefinition {
    let auras = || ObjectFilter::permanent().subtype("Aura");
    CardDefinition::planeswalker(
        THE_UNLUCKIEST_PLANESWALKER,
        "The Unluckiest Planeswalker",
        "{2}{R}",
        "",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // Rule 605.1a: a loyalty ability isn't a mana ability.
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: ANY_COLOR.to_vec(),
                    count: 1,
                },
                restriction: None,
                rider: Some(ManaRider::WhenSpent {
                    spells: ObjectFilter::spell().subtype("Aura"),
                    effect: Box::new(Effect::create_tokens(
                        CardDefinition::creature_token("Gremlin", &[Color::Red], &["Gremlin"], 1, 1),
                        1,
                    )),
                    on_ability: None,
                    this_turn: true,
                }),
                persistent: false,
            },
        )
        .with_text("+1: Add one mana of any color. When you spend this mana to cast an Aura spell this turn, create a 1/1 red Gremlin creature token."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Scaled(Box::new(count(auras().you_control())), 2),
                },
                // Rules 303.4j / 701.3b: one that can't enchant them stays.
                Effect::AttachToThatPlayer {
                    what: Objects::Matching(
                        auras().with(Predicate::AttachedToPlayer(ControllerFilter::You)),
                    ),
                    player: PlayerRef::EachOpponent,
                },
            ]),
        )
        .with_text("−3: Discard your hand, then draw cards equal to twice the number of Auras you control. For each Aura attached to you, attach it to an opponent of your choice."),
    )
}
