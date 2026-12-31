use crate::helpers::*;
use crate::ids::TEMMET_NAKTAMUNS_WILL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Temmet, Naktamun's Will: Vigilance, menace
// Whenever you attack, draw a card, then discard a card.
// Whenever you draw a card, Zombies you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMMET_NAKTAMUNS_WILL,
        "Temmet, Naktamun's Will",
        "{2}{W}{U}{B}",
        &["Zombie", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
    .with_ability(
        Ability::triggered(Trigger::attack(Who::You, 1), vec![], loot())
            .with_text("Whenever you attack, draw a card, then discard a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::permanent().subtype("Zombie").you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you draw a card, Zombies you control get +1/+1 until end of turn."),
    )
}
