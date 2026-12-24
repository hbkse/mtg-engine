use crate::ids::FORTUNE_TELLERS_TALENT;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fortune Teller's Talent: (Gain the next level as a sorcery to add its ability.)
// You may look at the top card of your library any time.
// {3}{U}: Level 2
// As long as you've cast a spell this turn, you may play cards from the top of your library.
// {2}{U}: Level 3
// Spells you cast from anywhere other than your hand cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::class(FORTUNE_TELLERS_TALENT, "Fortune Teller's Talent", "{U}")
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .class_level(
            2,
            "{3}{U}",
            vec![Ability::Static(StaticAbility::MayPlay {
                filter: ObjectFilter::card_in_library()
                    .you_control()
                    .top_of_library(),
                cast_only: false,
                free: false,
                once_per_type: false,
                condition: Some(Condition::Happened {
                    event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                    window: Window::ThisTurn,
                }),
                additional_costs: vec![],
                life_for_mana_value: false,
                exiled_instead_of_graveyard: false,
            })],
        )
        .class_level(
            3,
            "{2}{U}",
            vec![Ability::Static(StaticAbility::CostReduction {
                spells: ObjectFilter::in_zone(FilterZone::Any).not_cast_from_hand(),
                amount: 2,
                per: None,
            })],
        )
}
