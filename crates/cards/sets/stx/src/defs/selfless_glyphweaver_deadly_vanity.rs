use crate::helpers::*;
use crate::ids::SELFLESS_GLYPHWEAVER_DEADLY_VANITY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Selfless Glyphweaver: Exile this creature: Creatures you control gain indestructible until end of turn.
// // Deadly Vanity: Choose a creature or planeswalker, then destroy all other creatures and planeswalkers.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELFLESS_GLYPHWEAVER_DEADLY_VANITY,
        "Selfless Glyphweaver",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::ExileThis],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Indestructible,
            ),
        )
        .with_text(
            "Exile this creature: Creatures you control gain indestructible until end of turn.",
        ),
    )
    .with_modal_back_face(
        CardDefinition::sorcery(
            SELFLESS_GLYPHWEAVER_DEADLY_VANITY,
            "Deadly Vanity",
            "{5}{B}{B}{B}",
        )
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: creature_or_planeswalker(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::Destroy(Objects::Matching(
                    creature_or_planeswalker().other_than(Objects::named("chosen")),
                )),
            ]),
        ),
    )
}
