use crate::ids::KITSUNE_PALLIATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Kitsune Palliator: {T}: Prevent the next 1 damage that would be dealt to each creature and each player this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KITSUNE_PALLIATOR, "Kitsune Palliator", "{2}{W}", &["Fox", "Cleric"], 0, 2)
.with_ability(Ability::activated(vec![Cost::Tap], vec![], DamageShield::to(DamageTo::Several(vec![DamageTo::Each(ObjectFilter::creature()), DamageTo::Players(PlayerRef::EachPlayer)])).next(Amount::Fixed(1)).effect()).with_text("{T}: Prevent the next 1 damage that would be dealt to each creature and each player this turn."))
}
