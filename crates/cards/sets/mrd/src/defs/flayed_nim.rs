use crate::helpers::*;
use crate::ids::FLAYED_NIM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;

// Flayed Nim: Whenever this creature deals combat damage to a creature, that creature's controller loses that much life.
// {2}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAYED_NIM, "Flayed Nim", "{3}{B}", &["Skeleton"], 2, 2)
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Creature), vec![], Effect::LoseLife { player: PlayerRef::ControllerOf(That::Triggering), amount: Amount::EventAmount }).with_text("Whenever this creature deals combat damage to a creature, that creature's controller loses that much life."))
.with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}{B}: Regenerate this creature."),
    )
}
