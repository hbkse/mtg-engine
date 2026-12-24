use crate::helpers::*;
use crate::ids::CRUEL_DECEIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Cruel Deceiver: {1}: Look at the top card of your library.
// {2}: Reveal the top card of your library. If it's a land card, this creature gains "Whenever this creature deals damage to a creature, destroy that creature" until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRUEL_DECEIVER, "Cruel Deceiver", "{1}{B}", &["Spirit"], 2, 1)
.with_ability(deceiver_look())
.with_ability(deceiver(Effect::gain_ability(Objects::This, Ability::triggered(
    Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Creature), vec![], Effect::Destroy(Objects::Triggering))
    .with_text("Whenever this creature deals damage to a creature, destroy that creature.")), "{2}: Reveal the top card of your library. If it's a land card, this creature gains \"Whenever this creature deals damage to a creature, destroy that creature\" until end of turn. Activate only once each turn."))
}
