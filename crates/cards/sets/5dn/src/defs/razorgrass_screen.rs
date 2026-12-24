use crate::ids::RAZORGRASS_SCREEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Razorgrass Screen: Defender (This creature can't attack.)
// This creature blocks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORGRASS_SCREEN,
        "Razorgrass Screen",
        "{1}",
        &["Wall"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlocksIfAble,
    }))
}
