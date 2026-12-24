use crate::helpers::*;
use crate::ids::STORMSPLITTER;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Stormsplitter: Haste
// Whenever you cast an instant or sorcery spell, create a token that's a copy of this creature. Exile that token at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMSPLITTER,
        "Stormsplitter",
        "{3}{R}",
        &["Otter", "Wizard"],
        1,
        4,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell()),
            vec![],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::This,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
}.named("created"),
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a token that's a copy of this creature. Exile that token at the beginning of the next end step."),
    )
}
