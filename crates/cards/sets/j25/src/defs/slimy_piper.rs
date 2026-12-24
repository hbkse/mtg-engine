use crate::helpers::*;
use crate::ids::SLIMY_PIPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Slimy Piper: Whenever this creature attacks, it gets +1/+1 until end of turn. If you control four or more creatures, it gets +2/+2 and gains indestructible until end of turn instead. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIMY_PIPER,
        "Slimy Piper",
        "{1}{G}",
        &["Fungus", "Bard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::if_else(
                control_at_least(creatures_you_control(), 4),
                Effect::seq(vec![
                    Effect::pump_self(2, 2),
                    Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                ]),
                Effect::pump_self(1, 1),
            ),
        )
        .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn. If you control four or more creatures, it gets +2/+2 and gains indestructible until end of turn instead."),
    )
}
