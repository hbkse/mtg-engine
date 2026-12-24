use crate::helpers::*;
use crate::ids::MIRROR_SIGIL_SERGEANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Mirror-Sigil Sergeant: Trample
// At the beginning of your upkeep, if you control a blue permanent, you may create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRROR_SIGIL_SERGEANT, "Mirror-Sigil Sergeant", "{5}{W}", &["Rhino", "Soldier"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                you_control_one(ObjectFilter::permanent().color(Color::Blue)),
                vec![],
                Effect::Optional {
                    effect: Box::new(token_copy(Objects::This, Default::default())),
                },
            )
            .with_text("At the beginning of your upkeep, if you control a blue permanent, you may create a token that's a copy of this creature."),
        )
}
