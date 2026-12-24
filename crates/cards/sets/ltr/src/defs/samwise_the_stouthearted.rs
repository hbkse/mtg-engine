use crate::helpers::*;
use crate::ids::SAMWISE_THE_STOUTHEARTED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Samwise the Stouthearted: Flash
// When Samwise enters, choose up to one target permanent card in your graveyard that was put there from the battlefield this turn. Return it to your hand. Then the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAMWISE_THE_STOUTHEARTED, "Samwise the Stouthearted", "{1}{W}", &["Halfling", "Peasant"], 2, 1)
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .put_into_graveyard_from_battlefield_this_turn(),
            )
            .optional()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::ring_tempts_you(),
            ]),
        )
        .with_text("When Samwise enters, choose up to one target permanent card in your graveyard that was put there from the battlefield this turn. Return it to your hand. Then the Ring tempts you."),
    )
}
