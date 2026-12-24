use crate::helpers::*;
use crate::ids::BARU_FIST_OF_KROSA;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Baru, Fist of Krosa: Whenever a Forest enters, green creatures you control get +1/+1 and gain trample until end of turn.
// Grandeur — Discard another card named Baru, Fist of Krosa: Create an X/X green Wurm creature token, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    let green_creatures = || Objects::Matching(creatures_you_control().color(Color::Green));
    let wurm = CardDefinition::creature_token("Wurm", &[Color::Green], &["Wurm"], 0, 0)
        .star_pt(true, true);
    CardDefinition::creature(
        BARU_FIST_OF_KROSA,
        "Baru, Fist of Krosa",
        "{3}{G}{G}",
        &["Human", "Druid"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Forest")),
            vec![],
            // Rule 611.2c: the creatures as the ability resolves.
            Effect::seq(vec![
                Effect::Pump {
                    what: green_creatures(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(green_creatures(), Keyword::Trample),
            ]),
        )
        .with_text("Whenever a Forest enters, green creatures you control get +1/+1 and gain trample until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().named("Baru, Fist of Krosa"),
            )],
            vec![],
            Effect::sized_tokens(
                wurm,
                Amount::Fixed(1),
                count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ),
        )
        .with_text("Grandeur — Discard another card named Baru, Fist of Krosa: Create an X/X green Wurm creature token, where X is the number of lands you control."),
    )
}
