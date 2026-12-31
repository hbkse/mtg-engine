use crate::helpers::*;
use crate::ids::GENERALS_ENFORCER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// General's Enforcer: Legendary Humans you control have indestructible.
// {2}{W}{B}: Exile target card from a graveyard. If it was a creature card, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GENERALS_ENFORCER, "General's Enforcer", "{W}{B}", &["Human", "Soldier"], 2, 3)
    .with_ability(Ability::grant(ObjectFilter::permanent().you_control().subtype("Human").supertype(Supertype::Legendary), Keyword::Indestructible))
    .with_ability(Ability::activated(
        vec![mana("{2}{W}{B}")],
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard().for_any_player())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("exiled"),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                },
                Effect::create_tokens(token("iko", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
            ),
        ]),
    )
    .with_text("{2}{W}{B}: Exile target card from a graveyard. If it was a creature card, create a 1/1 white Human Soldier creature token."))
}
