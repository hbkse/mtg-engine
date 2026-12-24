use crate::helpers::*;
use crate::ids::STEEL_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Steel Hellkite: Flying. {2}: This creature gets +1/+0 until end of turn. {X}: Destroy each nonland permanent with mana value X whose controller was dealt combat damage by this creature this turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEEL_HELLKITE, "Steel Hellkite", "{6}", &["Dragon"], 5, 5)
        .also_type(Artifact)
        .with_keywords(&[Flying])
        .with_ability(Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        ).with_text("{2}: This creature gets +1/+0 until end of turn."))
        .with_ability(Ability::activated_once_per_turn(
            vec![mana("{X}")],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .not_type(Land)
                    .mana_value_amount(Amount::X)
                    .dealt_combat_damage_by_source(),
            )),
        ).with_text("{X}: Destroy each nonland permanent with mana value X whose controller was dealt combat damage by this creature this turn. Activate only once each turn."))
}
