use crate::helpers::*;
use crate::ids::MISTFORM_WARCHIEF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mistform Warchief: Creature spells you cast that share a creature type with this creature cost {1} less to cast.
// {T}: This creature becomes the creature type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_WARCHIEF,
        "Mistform Warchief",
        "{2}{U}",
        &["Illusion"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .with_type(CardType::Creature)
            .shares(SharedQuality::CreatureType, ObjectFilter::attached_self()),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            become_type_of_choice(Objects::This),
        )
        .with_text(
            "{T}: This creature becomes the creature type of your choice until end of turn.",
        ),
    )
}
