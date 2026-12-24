use crate::ids::ETERNAL_SCOURGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eternal Scourge: You may cast this card from exile.
// When this creature becomes the target of a spell or ability an opponent controls, exile this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ETERNAL_SCOURGE, "Eternal Scourge", "{3}", &["Eldrazi", "Horror"], 3, 3)
        .with_ability(Ability::may_cast_this_from(FilterZone::Exile))
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
                vec![],
                Effect::exile(Objects::This),
            )
            .with_text("When this creature becomes the target of a spell or ability an opponent controls, exile this creature."),
        )
}
