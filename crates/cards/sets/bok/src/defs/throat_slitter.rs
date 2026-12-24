use crate::ids::THROAT_SLITTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Throat Slitter: Ninjutsu {2}{B} ({2}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, destroy target nonblack creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THROAT_SLITTER, "Throat Slitter", "{4}{B}", &["Rat", "Ninja"], 2, 2)
.with_ability(Ability::ninjutsu("{2}{B}"))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![TargetSpec::object(ObjectFilter::creature().not_color(Color::Black).triggering_player_controls())], Effect::Destroy(Objects::Target(0))).with_text("Whenever this creature deals combat damage to a player, destroy target nonblack creature that player controls."))
}
