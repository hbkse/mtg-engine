use crate::helpers::*;
use crate::ids::NARCI_FABLE_SINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Narci, Fable Singer: Lifelink
// Whenever you sacrifice an enchantment, draw a card.
// Whenever the final chapter ability of a Saga you control resolves, each opponent loses X life and you gain X life, where X is that Saga's mana value.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(NARCI_FABLE_SINGER, "Narci, Fable Singer", "{1}{W}{B}{G}", &["Human", "Bard"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().with_type(CardType::Enchantment).you_control()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you sacrifice an enchantment, draw a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::final_chapter_resolves(ObjectFilter::permanent().subtype("Saga").you_control()),
                vec![],
                Effect::seq(vec![
                    Effect::LoseLife { player: PlayerRef::EachOpponent, amount: x() },
                    Effect::GainLife { player: PlayerRef::Controller, amount: x() },
                ]),
            )
            .with_text("Whenever the final chapter ability of a Saga you control resolves, each opponent loses X life and you gain X life, where X is that Saga's mana value."),
        )
}
