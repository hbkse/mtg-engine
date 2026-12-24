use crate::helpers::*;
use crate::ids::TEKUTHAL_INQUIRY_DOMINUS;
use mtg_engine_core::ability::{
    Ability, Cost, Instead, Keyword::Flying, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Tekuthal, Inquiry Dominus: Flying
// If you would proliferate, proliferate twice instead.
// {1}{U/P}{U/P}, Remove three counters from among other artifacts, creatures, and planeswalkers you control: Put an indestructible counter on Tekuthal. ({U/P} can be paid with either {U} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEKUTHAL_INQUIRY_DOMINUS,
        "Tekuthal, Inquiry Dominus",
        "{2}{U}{U}",
        &["Phyrexian", "Horror"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Proliferate { who: Who::You },
        instead: Instead::Double,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{U/P}{U/P}"),
                Cost::remove_counters_from(ObjectFilter::permanent()
                        .any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Planeswalker,
                        ])
                        .you_control()
                        .other(), None, 3),
            ],
            vec![],
            put_counters(
                Objects::This,
                CounterKind::Named("indestructible".into()),
                1,
            ),
        )
        .with_text("{1}{U/P}{U/P}, Remove three counters from among other artifacts, creatures, and planeswalkers you control: Put an indestructible counter on Tekuthal."),
    )
}
