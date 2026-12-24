use crate::ids::WEBSTRIKE_ELITE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Webstrike Elite: Reach
// Cycling {X}{G}{G} ({X}{G}{G}, Discard this card: Draw a card.)
// When you cycle this card, destroy up to one target artifact or enchantment with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEBSTRIKE_ELITE,
        "Webstrike Elite",
        "{G}{G}",
        &["Insect", "Archer"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::cycling("{X}{G}{G}"))
    .with_ability(
        // Rules 702.29c / 107.3e: X is the X paid for the cycling cost.
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with(mtg_engine_core::target::Predicate::Type(vec![
                        CardType::Artifact,
                        CardType::Enchantment,
                    ]))
                    .mana_value_amount(Amount::X),
            )
            .optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When you cycle this card, destroy up to one target artifact or enchantment with mana value X."),
    )
}
