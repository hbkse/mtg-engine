use crate::ids::MNEMONIC_DELUGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mnemonic Deluge: Exile target instant or sorcery card from a graveyard. Copy that card three times. You may cast the copies without paying their mana costs. Exile Mnemonic Deluge.
// Rule 707.12a: whether to cast is chosen for each copy.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MNEMONIC_DELUGE, "Mnemonic Deluge", "{6}{U}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]),
        )],
        Effect::seq(vec![
            Effect::ExileWithSource(Objects::Target(0)),
            Effect::cast_copy_of(Objects::ExiledWithThis, true),
            Effect::cast_copy_of(Objects::ExiledWithThis, true),
            Effect::cast_copy_of(Objects::ExiledWithThis, true),
            Effect::exile(Objects::This),
        ]),
    )
}
