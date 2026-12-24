use crate::helpers::*;
use crate::ids::STORM_KILN_ARTIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Storm-Kiln Artist: This creature gets +1/+0 for each artifact you control.
// Magecraft — Whenever you cast or copy an instant or sorcery spell, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_KILN_ARTIST,
        "Storm-Kiln Artist",
        "{3}{R}",
        &["Dwarf", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        ),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![],
            Effect::create_tokens(token("stx", token_ids::TREASURE), 1),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, create a Treasure token."),
    )
}
