use crate::ids::SIGARDA_FONT_OF_BLESSINGS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sigarda, Font of Blessings: Flying
// Other permanents you control have hexproof.
// You may look at the top card of your library any time.
// You may cast Angel spells and Human spells from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGARDA_FONT_OF_BLESSINGS,
        "Sigarda, Font of Blessings",
        "{2}{G}{W}",
        &["Angel"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::grant(
        ObjectFilter::permanent().you_control().other(),
        Keyword::Hexproof,
    ))
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    // Rule 601.3: cast from the top of your library.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
            .subtype("Angel")
            .subtype("Human"),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
