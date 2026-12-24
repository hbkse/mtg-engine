use crate::helpers::*;
use crate::ids::FARM_MARKET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Farm // Market
// Farm ({2}{W}, Instant): Destroy target attacking or blocking creature.
// Market ({2}{U}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Draw two cards, then discard two cards.
pub fn card() -> CardDefinition {
    let id = FARM_MARKET;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Farm", "{2}{W}").spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::Destroy(Objects::Target(0)),
        ),
        CardDefinition::sorcery(id, "Market", "{2}{U}")
            .with_ability(Ability::aftermath())
            .spell(vec![], Effect::seq(vec![Effect::draw(2), discard(2)])),
    )
}
