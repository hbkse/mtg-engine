use crate::helpers::*;
use crate::ids::MACHINE_MAN_MODEL_X_51;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Machine Man, Model X-51: Whenever you cast a noncreature spell, put a +1/+1 counter on Machine Man and he gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MACHINE_MAN_MODEL_X_51,
        "Machine Man, Model X-51",
        "{4}",
        &["Robot", "Hero"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::gain_keyword(Objects::This, Flying),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell, put a +1/+1 counter on Machine Man and he gains flying until end of turn."),
    )
}
