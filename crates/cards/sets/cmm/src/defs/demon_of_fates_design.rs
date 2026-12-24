use crate::helpers::*;
use crate::ids::DEMON_OF_FATES_DESIGN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Demon of Fate's Design: Flying, trample
// Once during each of your turns, you may cast an enchantment spell by paying life equal to its mana value rather than paying its mana cost.
// {2}{B}, Sacrifice another enchantment: This creature gets +X/+0 until end of turn, where X is the sacrificed enchantment's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEMON_OF_FATES_DESIGN, "Demon of Fate's Design", "{4}{B}{B}", &["Demon"], 6, 6)
        .also_type(CardType::Enchantment)
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        // Rule 118.9: an alternative cost, all of it life; "this" in it is
        // the spell.
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::SpellAlternativeCost {
                spells: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
                cost: cost("{0}"),
                once_each_turn: true,
                casters: Who::You,
                x_is: None,
                other: vec![Cost::PayLifeAmount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaValue,
                })],
                as_though_flash: false,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::SacrificeMatching(another_enchantment())],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Quantity {
                        of: Objects::PermanentsPaidForCost,
                        what: Quantity::ManaValue,
                    },
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{2}{B}, Sacrifice another enchantment: This creature gets +X/+0 until end of turn, where X is the sacrificed enchantment's mana value."),
        )
}

fn another_enchantment() -> ObjectFilter {
    ObjectFilter::permanent()
        .with_type(CardType::Enchantment)
        .you_control()
        .other()
}
