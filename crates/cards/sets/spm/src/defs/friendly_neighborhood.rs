use crate::helpers::*;
use crate::ids::FRIENDLY_NEIGHBORHOOD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Friendly Neighborhood: Enchant land
// When this Aura enters, create three 1/1 green and white Human Citizen creature tokens.
// Enchanted land has "{1}, {T}: Target creature gets +1/+1 until end of turn for each creature you control. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    let creatures = count(creatures_you_control());
    CardDefinition::aura(
        FRIENDLY_NEIGHBORHOOD,
        "Friendly Neighborhood",
        "{3}{W}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("spm", token_ids::HUMAN_CITIZEN), 3),
        )
        .with_text("When this Aura enters, create three 1/1 green and white Human Citizen creature tokens."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated_sorcery(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: creatures.clone(),
                    toughness: creatures,
                },
            )
            .with_text("{1}, {T}: Target creature gets +1/+1 until end of turn for each creature you control. Activate only as a sorcery."),
        ),
    }))
}
