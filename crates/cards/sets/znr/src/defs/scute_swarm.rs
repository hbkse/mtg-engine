use crate::helpers::*;
use crate::ids::SCUTE_SWARM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Scute Swarm: Landfall — Whenever a land you control enters, create a 1/1 green Insect creature token. If you control six or more lands, create a token that's a copy of this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCUTE_SWARM, "Scute Swarm", "{2}{G}", &["Insect"], 1, 1)
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::if_else(
                    control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 6),
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        tapped: false,
                        of: Objects::This,
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
},
                    Effect::create_tokens(token("znr", token_ids::INSECT_1_1_GREEN), 1),
                ),
            )
            .with_text("Landfall — Whenever a land you control enters, create a 1/1 green Insect creature token. If you control six or more lands, create a token that's a copy of this creature instead."),
        )
}
