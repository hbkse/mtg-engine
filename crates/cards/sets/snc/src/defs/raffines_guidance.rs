use crate::ids::RAFFINES_GUIDANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Raffine's Guidance: Enchant creature
// Enchanted creature gets +1/+1.
// You may cast this card from your graveyard by paying {2}{W} rather than paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RAFFINES_GUIDANCE,
        "Raffine's Guidance",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    // Rule 601.3: a permission to cast it from the graveyard, only for
    // the alternative cost (118.9), which applies only to a cast from
    // there (judged while the card is still where it's cast from).
    .with_ability(Ability::CastFromGraveyardUsing(AlternativeCost::Printed))
    .with_ability(Ability::AlternativeCost {
        cost: ManaCost::parse("{2}{W}").expect("cost"),
        condition: Some(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_graveyard(),
        }),
        additional: vec![],
        spend_only_mana_from: None,
    })
}
