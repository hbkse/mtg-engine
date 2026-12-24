use crate::ids::SLICKSHOT_LOCKPICKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slickshot Lockpicker: When this creature enters, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost. (You may cast that card from your graveyard for its flashback cost. Then exile it.)
// Plot {2}{U} (You may pay {2}{U} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLICKSHOT_LOCKPICKER,
        "Slickshot Lockpicker",
        "{2}{U}",
        &["Human", "Rogue"],
        2,
        3,
    )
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
    .with_ability(Ability::plot("{2}{U}"))
}
