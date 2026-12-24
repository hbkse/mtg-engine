use crate::helpers::*;
use crate::ids::EMRAKUL_THE_PROMISED_END;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Emrakul, the Promised End: This spell costs {1} less to cast for each card type among cards in your graveyard.
// When you cast this spell, you gain control of target opponent during that player's next turn. After that turn, that player takes an extra turn.
// Flying, trample, protection from instants
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMRAKUL_THE_PROMISED_END,
        "Emrakul, the Promised End",
        "{13}",
        &["Eldrazi"],
        13,
        13,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(card_types_in_your_graveyard()))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::control_player(0, ForAsLongAs::DuringNextTurn(PlayerRef::Target(0))),
                Effect::ExtraTurnAfterNextTurn(PlayerRef::Target(0)),
            ]),
        )
        .with_text("When you cast this spell, you gain control of target opponent during that player's next turn. After that turn, that player takes an extra turn."),
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Instant),
    ))
}
