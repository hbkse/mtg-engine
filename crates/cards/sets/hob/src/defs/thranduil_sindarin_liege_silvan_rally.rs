use crate::helpers::*;
use crate::ids::THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Thranduil, Sindarin Liege: Other Elves you control get +1/+1.
// Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token.
// // Silvan Rally: Mill four cards, then put up to two land cards from among them into your hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY,
        "Thranduil, Sindarin Liege",
        "{2}{G/U}{G/U}",
        &["Elf", "Noble"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Elf")
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("hob", token_ids::ELF_1_1_GREEN), 1),
        )
        .with_text(
            "Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token.",
        ),
    )
    .with_adventure(
        CardDefinition::sorcery(
            THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY,
            "Silvan Rally",
            "{1}{G/U}{G/U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                }
                .named("milled"),
                // "From among them": the cards milled this way, wherever
                // they went (rule 701.17c).
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Land)
                        .among(Objects::named("milled")),
                    count: Amount::Fixed(2),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        ),
    )
}
