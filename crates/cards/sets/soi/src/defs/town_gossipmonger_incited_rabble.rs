use crate::helpers::*;
use crate::ids::TOWN_GOSSIPMONGER_INCITED_RABBLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Town Gossipmonger: {T}, Tap an untapped creature you control: Transform this creature.
// // Incited Rabble: This creature attacks each combat if able.
// {2}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWN_GOSSIPMONGER_INCITED_RABBLE,
        "Town Gossipmonger",
        "{W}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::tap_matching(creatures_you_control(), 1)],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("{T}, Tap an untapped creature you control: Transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            TOWN_GOSSIPMONGER_INCITED_RABBLE,
            "Incited Rabble",
            "",
            &["Human"],
            2,
            3,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, 0))
                .with_text("{2}: This creature gets +1/+0 until end of turn."),
        ),
    )
}
