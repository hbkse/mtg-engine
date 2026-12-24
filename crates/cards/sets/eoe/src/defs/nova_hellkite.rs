use crate::ids::NOVA_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Nova Hellkite: Flying, haste
// When this creature enters, it deals 1 damage to target creature an opponent controls.
// Warp {2}{R} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOVA_HELLKITE,
        "Nova Hellkite",
        "{3}{R}{R}",
        &["Dragon"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::damage(1, 0),
        )
        .with_text(
            "When this creature enters, it deals 1 damage to target creature an opponent controls.",
        ),
    )
    .with_ability(Ability::warp("{2}{R}"))
}
