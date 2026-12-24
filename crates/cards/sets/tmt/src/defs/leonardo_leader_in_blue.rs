use crate::helpers::*;
use crate::ids::LEONARDO_LEADER_IN_BLUE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Leonardo, Leader in Blue: Sneak {3}{W}{W} (You may cast this spell for {3}{W}{W} if you also return an unblocked attacker you control to hand during the declare blockers step. He enters tapped and attacking.)
// When Leonardo enters, if his sneak cost was paid, creatures you control get +2/+0 until end of turn.
// {1}{W}: Leonardo gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONARDO_LEADER_IN_BLUE,
        "Leonardo, Leader in Blue",
        "{W}",
        &["Mutant", "Ninja", "Turtle"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::sneak("{3}{W}{W}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AlternativeCostPaid(AlternativeCost::Sneak),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("When Leonardo enters, if his sneak cost was paid, creatures you control get +2/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{1}{W}: Leonardo gains first strike until end of turn."),
    )
}
