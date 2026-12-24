use crate::ids::SHIVAN_METEOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Shivan Meteor: Shivan Meteor deals 13 damage to target creature.
// Suspend 2—{1}{R}{R} (Rather than cast this card from your hand, you may pay {1}{R}{R} and exile it with two time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHIVAN_METEOR, "Shivan Meteor", "{3}{R}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(13, 0))
        .suspend(2, "{1}{R}{R}")
}
