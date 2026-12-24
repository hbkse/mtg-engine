use crate::ids::OATHKEEPER_TAKENOS_DAISHO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Oathkeeper, Takeno's Daisho: Equipped creature gets +3/+1.
// Whenever equipped creature dies, return that card to the battlefield under your control if it's a Samurai card.
// When Oathkeeper is put into a graveyard from the battlefield, exile equipped creature.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OATHKEEPER_TAKENOS_DAISHO, "Oathkeeper, Takeno's Daisho", "{3}")
.with_subtypes(&["Equipment"])
.legendary()
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness { filter: ObjectFilter::attached(), power: Amount::Fixed(3), toughness: Amount::Fixed(1) }))
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::attached()), vec![],
    Effect::when(Condition::Matches { what: Objects::Triggering, filter: ObjectFilter::card_in_graveyard().subtype("Samurai") }, Effect::put_onto_battlefield(Objects::Triggering))).with_text("Whenever equipped creature dies, return that card to the battlefield under your control if it's a Samurai card."))
.with_ability(Ability::triggered(Trigger::this_dies(), vec![], Effect::exile(Objects::Attached)).with_text("When Oathkeeper is put into a graveyard from the battlefield, exile equipped creature."))
}
