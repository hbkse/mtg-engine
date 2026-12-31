use crate::ids::BRAMBLEGUARD_VETERAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Brambleguard Veteran: Whenever you expend 4, Raccoons you control get +1/+1 and gain vigilance until end of turn. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
pub fn card() -> CardDefinition {
    // The Raccoons you control as the ability resolves (611.2c does not
    // apply: a one-shot effect on a fixed set).
    let raccoons = || Objects::Matching(ObjectFilter::permanent().subtype("Raccoon").you_control());
    CardDefinition::creature(
        BRAMBLEGUARD_VETERAN,
        "Brambleguard Veteran",
        "{1}{G}{G}",
        &["Raccoon", "Warrior"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 4),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: raccoons(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(raccoons(), Keyword::Vigilance),
            ]),
        )
        .with_text("Whenever you expend 4, Raccoons you control get +1/+1 and gain vigilance until end of turn."),
    )
}
