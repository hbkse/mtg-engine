use crate::helpers::*;
use crate::ids::PYREWOOD_GEARHULK;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Pyrewood Gearhulk: Vigilance, menace
// When this creature enters, other creatures you control get +2/+2 and gain vigilance and menace until end of turn. Damage can't be prevented this turn.
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(creatures_you_control().other());
    CardDefinition::creature(
        PYREWOOD_GEARHULK,
        "Pyrewood Gearhulk",
        "{2}{R}{R}{G}{G}",
        &["Construct"],
        7,
        7,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: others(),
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
                Effect::gain_keyword(others(), Keyword::Vigilance),
                Effect::gain_keyword(others(), Keyword::Menace),
                Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
            ]),
        )
        .with_text("When this creature enters, other creatures you control get +2/+2 and gain vigilance and menace until end of turn. Damage can't be prevented this turn."),
    )
}
