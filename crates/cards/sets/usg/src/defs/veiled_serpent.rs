use crate::helpers::*;
use crate::ids::VEILED_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Veiled Serpent: When an opponent casts a spell, if this permanent is an enchantment, it becomes a 4/4 Serpent creature with "This creature can't attack unless defending player controls an Island."
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VEILED_SERPENT, "Veiled Serpent", "{2}{U}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell()), becomes_creature(4, 4, &["Serpent"], vec![Ability::Static(StaticAbility::Restriction { filter: ObjectFilter::attached_self(), restriction: Restriction::CantAttackUnlessDefendingPlayer(one_exists(ObjectFilter::permanent().subtype("Island").controlled_by(ControllerFilter::DefendingPlayer))) })]), "When an opponent casts a spell, if this permanent is an enchantment, it becomes a 4/4 Serpent creature with \"This creature can't attack unless defending player controls an Island.\""))
.with_ability(Ability::cycling("{2}"))
}
