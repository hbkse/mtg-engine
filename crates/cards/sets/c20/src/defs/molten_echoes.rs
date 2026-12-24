use crate::helpers::*;
use crate::ids::MOLTEN_ECHOES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Molten Echoes: As this enchantment enters, choose a creature type.
// Whenever a nontoken creature you control of the chosen type enters, create a token that's a copy of that creature. That token gains haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MOLTEN_ECHOES, "Molten Echoes", "{2}{R}{R}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().token(false).chosen_type()),
                vec![],
                Effect::seq(vec![
                    // Rule 707.2: a copy of the entering creature.
                    token_copy(Objects::Triggering, CopyExceptions::default()).named("created"),
                    // Rule 611.2a: no stated duration.
                    gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                    // Rule 603.7c: every token created (two with a token
                    // doubler).
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]),
            )
            .with_text("Whenever a nontoken creature you control of the chosen type enters, create a token that's a copy of that creature. That token gains haste. Exile it at the beginning of the next end step."),
        )
}
