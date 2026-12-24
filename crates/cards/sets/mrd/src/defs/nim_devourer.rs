use crate::helpers::*;
use crate::ids::NIM_DEVOURER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Nim Devourer: This creature gets +1/+0 for each artifact you control.
// {B}{B}: Return this card from your graveyard to the battlefield, then sacrifice a creature. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIM_DEVOURER, "Nim Devourer", "{3}{B}{B}", &["Zombie"], 4, 1)
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: artifacts_you_control(),
        toughness: Amount::Fixed(0),
    }))
.with_ability(only_during_your_upkeep(from_graveyard(vec![mana("{B}{B}")], vec![], Effect::seq(vec![Effect::put_onto_battlefield(Objects::This), Effect::PlayerSacrifices { player: PlayerRef::Controller, filter: ObjectFilter::creature(), count: Amount::Fixed(1) }]), false)).with_text("{B}{B}: Return this card from your graveyard to the battlefield, then sacrifice a creature. Activate only during your upkeep."))
}
