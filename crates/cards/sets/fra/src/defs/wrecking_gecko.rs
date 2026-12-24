use crate::helpers::*;
use crate::ids::WRECKING_GECKO;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Wrecking Gecko: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// {6}{G}{G}: This creature gets +4/+4 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRECKING_GECKO,
        "Wrecking Gecko",
        "{4}{G}",
        &["Lizard", "Construct"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::activated(
            vec![mana("{6}{G}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(4, 4),
                Effect::gain_keyword(Objects::This, Trample),
            ]),
        )
        .with_text("{6}{G}{G}: This creature gets +4/+4 and gains trample until end of turn."),
    )
}
