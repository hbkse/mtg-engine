use crate::ids::GILT_LEAFS_EMBRACE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gilt-Leaf's Embrace: Flash
// Enchant creature
// When this Aura enters, enchanted creature gains trample and indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
// Enchanted creature gets +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GILT_LEAFS_EMBRACE,
        "Gilt-Leaf's Embrace",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::gain_keyword(Objects::Attached, Trample),
            Effect::gain_keyword(Objects::Attached, Indestructible),
        ]))
        .with_text("When this Aura enters, enchanted creature gains trample and indestructible until end of turn."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(0),
    }))
}
