use crate::helpers::*;
use crate::ids::SPLINTER_TWIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Splinter Twin: Enchant creature
// Enchanted creature has "{T}: Create a token that's a copy of this creature, except it has haste. Exile that token at the beginning of the next end step."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPLINTER_TWIN,
        "Splinter Twin",
        "{2}{R}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    // The enchanted creature, as it last existed if it left.
                    token_copy(
                        Objects::This,
                        CopyExceptions {
                            add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                            ..Default::default()
                        },
                    ).named("created"),
                    // Rule 603.7c: the token, fixed now.
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]),
            )
            .with_text("{T}: Create a token that's a copy of this creature, except it has haste. Exile that token at the beginning of the next end step."),
        ),
    }))
}
