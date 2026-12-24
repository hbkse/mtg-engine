use crate::ids::ELSHA_OF_THE_INFINITE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Elsha of the Infinite: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// You may look at the top card of your library any time.
// You may cast noncreature spells from the top of your library. If you cast a spell this way, you may cast it as though it had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELSHA_OF_THE_INFINITE,
        "Elsha of the Infinite",
        "{2}{U}{R}{W}",
        &["Djinn", "Monk"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        filter: ObjectFilter::card_in_library()
            .you_own()
            .top_of_library()
            .not_type(CardType::Creature),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
        exiled_instead_of_graveyard: false,
    }))
    .with_ability(Ability::Static(StaticAbility::CastThisWayAsThoughFlash))
}
