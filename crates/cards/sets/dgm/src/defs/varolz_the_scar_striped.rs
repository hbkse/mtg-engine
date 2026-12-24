use crate::helpers::*;
use crate::ids::VAROLZ_THE_SCAR_STRIPED;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Varolz, the Scar-Striped: Each creature card in your graveyard has scavenge. The scavenge cost is equal to its mana cost. (Exile a creature card from your graveyard and pay its mana cost: Put a number of +1/+1 counters equal to that card's power on target creature. Scavenge only as a sorcery.)
// Sacrifice another creature: Regenerate Varolz.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAROLZ_THE_SCAR_STRIPED,
        "Varolz, the Scar-Striped",
        "{1}{B}{G}",
        &["Troll", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_graveyard()
            .with_type(CardType::Creature)
            .you_own(),
        ability: Box::new(Ability::scavenge_equal_to_mana_cost()),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Sacrifice another creature: Regenerate Varolz."),
    )
}
