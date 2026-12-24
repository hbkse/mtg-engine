use crate::helpers::*;
use crate::ids::PSYCHIC_OVERLOAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Psychic Overload: Enchant permanent
// When this Aura enters, tap enchanted permanent.
// Enchanted permanent doesn't untap during its controller's untap step.
// Enchanted permanent has "Discard two artifact cards: Untap this permanent."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PSYCHIC_OVERLOAD,
        "Psychic Overload",
        "{3}{U}",
        ObjectFilter::permanent(),
    )
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted permanent."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::activated(
            vec![Cost::discard_cards(
                ObjectFilter::card_in_hand().with_type(CardType::Artifact),
                2,
                vec![],
            )],
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Discard two artifact cards: Untap this permanent."),
    ))
}
