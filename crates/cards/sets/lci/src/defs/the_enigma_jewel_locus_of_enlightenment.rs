use crate::helpers::*;
use crate::ids::THE_ENIGMA_JEWEL_LOCUS_OF_ENLIGHTENMENT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{Color, ManaRestriction, ManaType};
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Enigma Jewel: The Enigma Jewel enters tapped.
// {T}: Add {C}{C}. Spend this mana only to activate abilities.
// Craft with four or more nonlands with activated abilities {8}{U} ({8}{U}, Exile this artifact, Exile the four or more from among other permanents you control and/or cards in your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Locus of Enlightenment: Locus of Enlightenment has each activated ability of the exiled cards used to craft it. You may activate each of those abilities only once each turn.
// Whenever you activate an ability that isn't a mana ability, copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_ENIGMA_JEWEL_LOCUS_OF_ENLIGHTENMENT, "The Enigma Jewel", "{U}")
        .legendary()
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Colorless]),
            // Any ability's cost, mana abilities' included.
            restriction: Some(ManaRestriction {
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        // Rules 702.167b / 602.1: nonland permanents and cards with
        // activated abilities.
        .with_ability(Ability::craft(
            "four or more nonlands with activated abilities",
            ObjectFilter::in_zone(FilterZone::Any)
                .not_type(CardType::Land)
                .with_activated_ability(),
            craft::at_least(4),
            "{8}{U}",
        ))
        .with_back_face(
            CardDefinition::artifact(
                THE_ENIGMA_JEWEL_LOCUS_OF_ENLIGHTENMENT,
                "Locus of Enlightenment",
                "",
            )
            .legendary()
            .with_color_indicator(&[Color::Blue])
            // Rules 613.1f / 702.167c / 602.5b.
            .with_ability(Ability::Static(
                StaticAbility::has_abilities_of(ObjectFilter::used_to_craft_it(), false)
                    .activated_only_once_each_turn(),
            ))
            .with_ability(
                Ability::triggered(
                    Trigger::activates_ability(Who::You, false),
                    vec![],
                    Effect::CopyAbility { target: Objects::TriggeringOther },
                )
                .with_text("Whenever you activate an ability that isn't a mana ability, copy it. You may choose new targets for the copy."),
            ),
        )
}
