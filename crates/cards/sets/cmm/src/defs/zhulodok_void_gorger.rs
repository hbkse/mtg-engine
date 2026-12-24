use crate::helpers::*;
use crate::ids::ZHULODOK_VOID_GORGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Zhulodok, Void Gorger: Colorless spells you cast from your hand with mana value 7 or greater have "Cascade, cascade." (When you cast one, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order. Then do it again.)
pub fn card() -> CardDefinition {
    // Rule 702.85c: each instance of cascade triggers separately.
    let cascade = || {
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell()
                .colorless()
                .min_mana_value(7)
                .cast_from_hand(),
            ability: Box::new(Ability::cascade()),
        })
    };
    CardDefinition::creature(
        ZHULODOK_VOID_GORGER,
        "Zhulodok, Void Gorger",
        "{5}{C}",
        &["Eldrazi"],
        7,
        4,
    )
    .legendary()
    .with_ability(cascade())
    .with_ability(cascade())
}
