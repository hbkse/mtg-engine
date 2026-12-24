use crate::helpers::*;
use crate::ids::OKINA_TEMPLE_TO_THE_GRANDFATHERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Okina, Temple to the Grandfathers: {T}: Add {G}.
// {G}, {T}: Target legendary creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(
        OKINA_TEMPLE_TO_THE_GRANDFATHERS,
        "Okina, Temple to the Grandfathers",
    )
    .legendary()
    .with_ability(Ability::tap_for_mana(Green))
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().supertype(Supertype::Legendary),
            )],
            Effect::pump(0, 1, 1),
        )
        .with_text("{G}, {T}: Target legendary creature gets +1/+1 until end of turn."),
    )
}
