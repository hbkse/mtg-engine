use crate::ids::WANDAS_VISION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wanda's Vision: Whenever you cast your second spell each turn, exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    let nonland = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    CardDefinition::enchantment(WANDAS_VISION, "Wanda's Vision", "{3}{R}{R}").with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(nonland()),
                    with_source: false,
                }
                .named("exiled"),
                // "That card": the nonland card among those exiled.
                Effect::may_cast(
                    Objects::Matching(nonland().among(Objects::named("exiled"))),
                    true,
                ),
            ]),
        )
        .with_text("Whenever you cast your second spell each turn, exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost."),
    )
}
