use crate::ids::ARCO_FLAGELLANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Arco-Flagellant: Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// This creature can't block.
// Endurant — Pay 3 life: This creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCO_FLAGELLANT,
        "Arco-Flagellant",
        "{2}{B}",
        &["Human"],
        3,
        1,
    )
    .squad("{2}")
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(3)],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("Endurant — Pay 3 life: This creature gains indestructible until end of turn."),
    )
}
