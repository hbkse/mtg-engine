use crate::ids::SUNS_BOUNTY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sun's Bounty: You gain 4 life.
// Recover {1}{W} (When a creature is put into your graveyard from the battlefield, you may pay {1}{W}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUNS_BOUNTY, "Sun's Bounty", "{1}{W}")
        .spell(vec![], Effect::gain_life(4))
        .with_ability(Ability::recover("{1}{W}"))
}
