use crate::helpers::*;
use crate::ids::CODIE_RAVENOUS_CODEX;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Codie, Ravenous Codex: Whenever you cast a prepared spell, copy it. You may choose new targets for the copy. {W}{U}{B}{R}{G}, {T}: Each creature you control becomes prepared. (Only creatures with prepare spells can become prepared.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CODIE_RAVENOUS_CODEX, "Codie, Ravenous Codex", "{3}")
        .also_type(Creature)
        .legendary()
        .with_subtypes(&["Book", "Construct"])
        .with_pt(1, 4)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().prepared(true)),
                vec![],
                Effect::copy_spell(Objects::Triggering),
            )
            .with_text("Whenever you cast a prepared spell, copy it. You may choose new targets for the copy."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{W}{U}{B}{R}{G}")), Cost::Tap],
                vec![],
                Effect::BecomePrepared(Objects::Matching(ObjectFilter::creature().you_control())),
            )
            .with_text("{W}{U}{B}{R}{G}, {T}: Each creature you control becomes prepared."),
        )
}
