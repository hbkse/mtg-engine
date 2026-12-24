use crate::helpers::*;
use crate::ids::SALVATION_COLOSSUS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Salvation Colossus: Flying, vigilance, trample
// Whenever you attack, other creatures you control get +2/+2 and gain indestructible until end of turn.
// Unearth—Pay eight {E}. (Pay eight energy counters: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(creatures_you_control().other());
    CardDefinition::creature(
        SALVATION_COLOSSUS,
        "Salvation Colossus",
        "{6}{W}{W}",
        &["Construct"],
        9,
        9,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: others(),
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
                Effect::gain_keyword(others(), Keyword::Indestructible),
            ]),
        )
        .with_text("Whenever you attack, other creatures you control get +2/+2 and gain indestructible until end of turn."),
    )
    .with_ability(Ability::unearth_with(vec![Cost::PayEnergy(8)]))
}
