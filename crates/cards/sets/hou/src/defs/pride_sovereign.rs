use crate::helpers::*;
use crate::ids::PRIDE_SOVEREIGN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pride Sovereign: This creature gets +1/+1 for each other Cat you control.
// {W}, {T}, Exert this creature: Create two 1/1 white Cat creature tokens with lifelink. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRIDE_SOVEREIGN, "Pride Sovereign", "{2}{G}", &["Cat"], 2, 2)
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(ObjectFilter::permanent().subtype("Cat").you_control().other()),
        toughness: count(ObjectFilter::permanent().subtype("Cat").you_control().other()),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap, Cost::ExertThis],
            vec![],
            Effect::create_tokens(token("hou", token_ids::CAT_1_1_WHITE_LIFELINK), 2),
        )
        .with_text("{W}, {T}, Exert this creature: Create two 1/1 white Cat creature tokens with lifelink."),
    )
}
