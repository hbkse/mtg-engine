use crate::ids::BRIGHTGLASS_GEARHULK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Brightglass Gearhulk: First strike, trample
// When this creature enters, you may search your library for up to two artifact, creature, and/or enchantment cards with mana value 1 or less, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGHTGLASS_GEARHULK,
        "Brightglass Gearhulk",
        "{G}{G}{W}{W}",
        &["Construct"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::FirstStrike, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Artifact, CardType::Creature, CardType::Enchantment])
                        .max_mana_value(1),
                    max: Amount::Fixed(2),
                    together: vec![],
                    destination: CardDestination::Hand,
                }),
            },
        )
        .with_text("When this creature enters, you may search your library for up to two artifact, creature, and/or enchantment cards with mana value 1 or less, reveal them, put them into your hand, then shuffle."),
    )
}
