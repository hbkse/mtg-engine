use crate::helpers::*;
use crate::ids::EATER_OF_VIRTUE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Eater of Virtue: Whenever equipped creature dies, exile it.
// Equipped creature gets +2/+0.
// As long as a card exiled with Eater of Virtue has flying, equipped creature has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, and vigilance.
// Equip {1}
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::equipment(EATER_OF_VIRTUE, "Eater of Virtue", "{1}", "{1}")
        .legendary()
        .with_ability(
            // Rule 607.2a: exiled "with" this, for the abilities below.
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::ExileWithSource(Objects::Triggering),
            )
            .with_text("Whenever equipped creature dies, exile it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        // Rules 613.1f / 702.11d: a hexproof variant ("hexproof from black")
        // is gained as it is.
        .with_ability(Ability::Static(
            StaticAbility::has_keyword_abilities_of(
                exiled(),
                &[
                    Keyword::Flying,
                    Keyword::FirstStrike,
                    Keyword::DoubleStrike,
                    Keyword::Deathtouch,
                    Keyword::Haste,
                    Keyword::Hexproof,
                    Keyword::Indestructible,
                    Keyword::Lifelink,
                    Keyword::Menace,
                    Keyword::Reach,
                    Keyword::Trample,
                    Keyword::Vigilance,
                ],
            )
            .given_to(ObjectFilter::attached()),
        ))
        // Rules 613.1f / 702.16: each protection ability of those cards.
        .with_ability(Ability::Static(
            StaticAbility::has_protection_abilities_of(exiled()).given_to(ObjectFilter::attached()),
        ))
}
