use crate::helpers::*;
use crate::ids::MORTIVORE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mortivore: Mortivore's power and toughness are each equal to the number of creature cards in all graveyards.
// {B}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    let creature_cards = || count(ObjectFilter::card_in_graveyard().with_type(Creature));
    CardDefinition::creature(MORTIVORE, "Mortivore", "{2}{B}{B}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: creature_cards(),
                toughness: creature_cards(),
            },
        ))
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        )
}
