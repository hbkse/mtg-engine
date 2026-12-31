use crate::helpers::*;
use crate::ids::CONQUERORS_GALLEON_CONQUERORS_FOOTHOLD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Conqueror's Galleon: When this Vehicle attacks, exile it at end of combat, then return it to the battlefield transformed under your control.
// Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)
// // Conqueror's Foothold: (Transforms from Conqueror's Galleon.)
// {T}: Add {C}.
// {2}, {T}: Draw a card, then discard a card.
// {4}, {T}: Draw a card.
// {6}, {T}: Return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        CONQUERORS_GALLEON_CONQUERORS_FOOTHOLD,
        "Conqueror's Galleon",
        "{4}",
    )
    .with_subtypes(&["Vehicle"])
    .with_pt(2, 10)
    .with_ability(
        Ability::when_attacks(Effect::delayed(
            DelayedAt::EndOfCombat,
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::put_onto_battlefield_transformed(
                    Objects::named("exiled"),
                    PlayerRef::Controller,
                    None,
                ),
            ]),
        ))
        .with_text("When this Vehicle attacks, exile it at end of combat, then return it to the battlefield transformed under your control."),
    )
    .with_ability(Ability::crew(4))
    .with_back_face(
        CardDefinition::land(
            CONQUERORS_GALLEON_CONQUERORS_FOOTHOLD,
            "Conqueror's Foothold",
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                draw_then_discard(1, 1),
            )
            .with_text("{2}, {T}: Draw a card, then discard a card."),
        )
        .with_ability(
            Ability::activated(vec![mana("{4}"), Cost::Tap], vec![], Effect::draw(1))
                .with_text("{4}, {T}: Draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_control(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{6}, {T}: Return target card from your graveyard to your hand."),
        ),
    )
}
