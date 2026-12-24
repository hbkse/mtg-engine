use crate::helpers::*;
use crate::ids::SCION_OF_OPULENCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Scion of Opulence: Whenever this creature or another nontoken Vampire you control dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// {R}, Sacrifice two artifacts: Exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_OPULENCE,
        "Scion of Opulence",
        "{2}{R}",
        &["Vampire", "Noble"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent()
                    .subtype("Vampire")
                    .token(false)
                    .you_control(),
            ])),
            vec![],
            Effect::create_tokens(token("vow", token_ids::TREASURE), 1),
        )
        .with_text("Whenever this creature or another nontoken Vampire you control dies, create a Treasure token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::sacrifice_permanents(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    2,
                    vec![],
                ),
            ],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("{R}, Sacrifice two artifacts: Exile the top card of your library. You may play that card this turn."),
    )
}
