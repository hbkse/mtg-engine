use crate::helpers::*;
use crate::ids::CAVERN_OF_SOULS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaRider, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// Cavern of Souls: As this land enters, choose a creature type.
// {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a creature spell of the chosen type, and that spell can't be countered.
pub fn card() -> CardDefinition {
    let creature_spell_of_the_type = || ObjectFilter::spell().with_type(Creature).chosen_type();
    CardDefinition::land(CAVERN_OF_SOULS, "Cavern of Souls")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::tap_for_mana(Colorless))
        // Rules 106.6 / 101.2: the spell it's spent on can't be countered.
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(creature_spell_of_the_type()),
                ..Default::default()
            }),
            rider: Some(ManaRider::SpellCantBeCountered {
                spells: creature_spell_of_the_type(),
            }),
            persistent: false,
        }))
}
