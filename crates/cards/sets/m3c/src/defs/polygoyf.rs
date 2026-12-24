use crate::ids::POLYGOYF;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Polygoyf: Trample, myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// Polygoyf's power is equal to the number of card types among cards in all graveyards and its toughness is equal to that number plus 1.
pub fn card() -> CardDefinition {
    let types = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::card_in_graveyard()),
        what: Aggregate::DistinctCardTypes,
    };
    CardDefinition::creature(POLYGOYF, "Polygoyf", "{2}{G}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::myriad())
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: types(),
                toughness: Amount::Plus(Box::new(types()), 1),
            },
        ))
}
