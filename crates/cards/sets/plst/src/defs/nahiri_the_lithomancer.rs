use crate::helpers::*;
use crate::ids::NAHIRI_THE_LITHOMANCER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nahiri, the Lithomancer: +2: Create a 1/1 white Kor Soldier creature token. You may attach an Equipment you control to it.
// −2: You may put an Equipment card from your hand or graveyard onto the battlefield.
// −10: Create a colorless Equipment artifact token named Stoneforged Blade. It has indestructible, "Equipped creature gets +5/+5 and has double strike," and equip {0}.
// Nahiri, the Lithomancer can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(NAHIRI_THE_LITHOMANCER, "Nahiri, the Lithomancer", "{3}{W}{W}", "Nahiri", 3)
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("c14", token_ids::KOR_SOLDIER), 1).named("created"),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().subtype("Equipment").you_control(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::Attach {
                    what: Objects::named("chosen"),
                    to: Objects::named("created"),
                },
            ]),
        )
        .with_text("+2: Create a 1/1 white Kor Soldier creature token. You may attach an Equipment you control to it."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandAndGraveyard,
                filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Equipment"),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("−2: You may put an Equipment card from your hand or graveyard onto the battlefield."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::create_tokens(token("c14", token_ids::STONEFORGED_BLADE), 1),
        )
        .with_text("−10: Create a colorless Equipment artifact token named Stoneforged Blade. It has indestructible, \"Equipped creature gets +5/+5 and has double strike,\" and equip {0}."),
    )
}
