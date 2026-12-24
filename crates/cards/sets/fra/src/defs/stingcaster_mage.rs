use crate::ids::STINGCASTER_MAGE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stingcaster Mage: Haste. When this creature enters, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STINGCASTER_MAGE,
        "Stingcaster Mage",
        "{1}{R}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .you_control(),
            )],
            Effect::GainFlashbackForManaCost {
                what: Objects::Target(0),
            },
        )
        .with_text("When this creature enters, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost."),
    )
}
