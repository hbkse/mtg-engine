use crate::helpers::*;
use crate::ids::GHOST_LIT_STALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Ghost-Lit Stalker: {4}{B}, {T}: Target player discards two cards. Activate only as a sorcery.
// Channel — {5}{B}{B}, Discard this card: Target player discards four cards. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHOST_LIT_STALKER, "Ghost-Lit Stalker", "{B}", &["Spirit"], 1, 1)
.with_ability(Ability::activated_sorcery(vec![mana("{4}{B}"), Cost::Tap], vec![TargetSpec::player()], discard_for(2, PlayerRef::Target(0))).with_text("{4}{B}, {T}: Target player discards two cards. Activate only as a sorcery."))
.with_ability(Ability::activated_sorcery(vec![mana("{5}{B}{B}"), Cost::DiscardThis], vec![TargetSpec::player()], discard_for(4, PlayerRef::Target(0))).with_text("Channel — {5}{B}{B}, Discard this card: Target player discards four cards. Activate only as a sorcery."))
}
