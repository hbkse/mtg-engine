use crate::helpers::*;
use crate::ids::HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heliod, the Radiant Dawn: When Heliod enters, return target enchantment card that isn't a God from your graveyard to your hand.
// {3}{U/P}: Transform Heliod. Activate only as a sorcery. ({U/P} can be paid with either {U} or 2 life.)
// // Heliod, the Warped Eclipse: You may cast spells as though they had flash.
// Spells you cast cost {1} less to cast for each card your opponents have drawn this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE,
        "Heliod, the Radiant Dawn",
        "{2}{W}{W}",
        &["God"],
        4,
        4,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Enchantment)
                    .not_subtype("God")
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Heliod enters, return target enchantment card that isn't a God from your graveyard to your hand."),
    )
    .with_ability(transform_ability(
        "{3}{U/P}",
        "{3}{U/P}: Transform Heliod. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE,
            "Heliod, the Warped Eclipse",
            "",
            &["Phyrexian", "God"],
            4,
            6,
        )
        .legendary()
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::White, Color::Blue])
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell(),
        }))
        .with_ability(Ability::Static(StaticAbility::CostReductionBy {
            spells: ObjectFilter::spell(),
            amount: Amount::count_this_turn(EventFilter::drew(Who::Opponent)),
        })),
    )
}
