use crate::helpers::*;
use crate::ids::SKYCLAVE_RELIC;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Skyclave Relic: Kicker {3}
// Indestructible
// When this artifact enters, if it was kicked, create two tapped tokens that are copies of this artifact.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKYCLAVE_RELIC, "Skyclave Relic", "{3}")
        .with_ability(Ability::kicker("{3}"))
        .with_keywords(&[Indestructible])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Kicked,
                vec![],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: true,
                    of: Objects::This,
                    count: Amount::Fixed(2),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
},
            )
            .with_text("When this artifact enters, if it was kicked, create two tapped tokens that are copies of this artifact."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
