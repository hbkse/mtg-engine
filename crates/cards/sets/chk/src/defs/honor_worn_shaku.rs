use crate::ids::HONOR_WORN_SHAKU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Honor-Worn Shaku: {T}: Add {C}.
// Tap an untapped legendary permanent you control: Untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HONOR_WORN_SHAKU, "Honor-Worn Shaku", "{3}")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::permanent()
                        .supertype(Supertype::Legendary)
                        .you_control()
                        .tapped(false),
                    1,
                )],
                vec![],
                Effect::Untap(Objects::This),
            )
            .with_text("Tap an untapped legendary permanent you control: Untap this artifact."),
        )
}
