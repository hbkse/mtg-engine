use crate::helpers::*;
use crate::ids::RUST_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Rust Elemental: Flying
// At the beginning of your upkeep, sacrifice another artifact. If you can't, tap this creature and you lose 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUST_ELEMENTAL, "Rust Elemental", "{4}", &["Elemental"], 4, 4)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::if_else(control_at_least(artifact().other(), 1),
    Effect::PlayerSacrifices { player: PlayerRef::Controller, filter: artifact().other(), count: Amount::Fixed(1) },
    Effect::seq(vec![Effect::Tap(Objects::This), lose(4, PlayerRef::Controller)]))).with_text("At the beginning of your upkeep, sacrifice another artifact. If you can't, tap this creature and you lose 4 life."))
}
