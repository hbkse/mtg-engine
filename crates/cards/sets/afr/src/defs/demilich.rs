use crate::helpers::*;
use crate::ids::DEMILICH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Demilich: This spell costs {U} less to cast for each instant and sorcery spell you've cast this turn.
// Whenever this creature attacks, exile up to one target instant or sorcery card from your graveyard. Copy it. You may cast the copy.
// You may cast this card from your graveyard by exiling four instant and/or sorcery cards from your graveyard in addition to paying its other costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEMILICH, "Demilich", "{U}{U}{U}{U}", &["Skeleton", "Wizard"], 4, 3)
    .with_ability(Ability::CostsLessMana {
        mana: cost("{U}"),
        times: Amount::spells_cast_this_turn(instant_or_sorcery_spell()),
    })
    .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard()).optional()],
        Effect::seq(vec![Effect::exile(Objects::Target(0)).named("exiled"), Effect::cast_copy_of(Objects::named("exiled"), false)]),
    )
    .with_text("Whenever this creature attacks, exile up to one target instant or sorcery card from your graveyard. Copy it. You may cast the copy."))
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![Cost::ExileAnyNumber {
        filter: instant_or_sorcery_in_your_graveyard(),
        together: vec![Together::AtLeast(Amount::Fixed(4)), Together::AtMost(Amount::Fixed(4))],
    }]))
}
