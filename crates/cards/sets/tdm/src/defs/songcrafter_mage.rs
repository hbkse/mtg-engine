use crate::ids::SONGCRAFTER_MAGE;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Songcrafter Mage: Flash
// When this creature enters, target instant or sorcery card in your graveyard gains harmonize until end of turn. Its harmonize cost is equal to its mana cost. (You may cast that card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile the spell.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SONGCRAFTER_MAGE,
        "Songcrafter Mage",
        "{G}{U}{R}",
        &["Human", "Bard"],
        3,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .you_control(),
            )],
            // Rules 702.180a / 613.1f: harmonize granted until end of turn,
            // its cost the card's mana cost.
            Effect::gain_ability(Objects::Target(0), Ability::harmonize_equal_to_mana_cost()),
        )
        .with_text("When this creature enters, target instant or sorcery card in your graveyard gains harmonize until end of turn. Its harmonize cost is equal to its mana cost."),
    )
}
