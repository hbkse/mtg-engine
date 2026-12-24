use crate::helpers::*;
use crate::ids::INKSHAPE_DEMONSTRATOR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Inkshape Demonstrator: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature gets +1/+0 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INKSHAPE_DEMONSTRATOR, "Inkshape Demonstrator", "{3}{W}", &["Elephant", "Cleric"], 3, 4)
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                repartee(),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 0),
                    Effect::gain_keyword(Objects::This, Lifelink),
                ]),
            )
            .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature gets +1/+0 and gains lifelink until end of turn."),
        )
}
