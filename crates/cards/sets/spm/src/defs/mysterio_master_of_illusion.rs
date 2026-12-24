use crate::helpers::*;
use crate::ids::MYSTERIO_MASTER_OF_ILLUSION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mysterio, Master of Illusion: When Mysterio enters, create a 3/3 blue Illusion Villain creature token for each nontoken Villain you control. Exile those tokens when Mysterio leaves the battlefield.
// Rule 607.2c: the leaves ability is linked to the tokens the enters ability created.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTERIO_MASTER_OF_ILLUSION,
        "Mysterio, Master of Illusion",
        "{3}{U}",
        &["Human", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("spm", token_ids::ILLUSION_VILLAIN)),
                    count: count(
                        ObjectFilter::permanent()
                            .subtype("Villain")
                            .token(false)
                            .you_control(),
                    ),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                }.named("created"),
                Effect::Link(Objects::named("created")),
            ]),
        )
        .with_text("When Mysterio enters, create a 3/3 blue Illusion Villain creature token for each nontoken Villain you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::exile(Objects::LinkedToThis),
        )
        .with_text("Exile those tokens when Mysterio leaves the battlefield."),
    )
}
