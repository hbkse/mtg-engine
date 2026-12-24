use crate::ids::HEAVEN_EARTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Heaven // Earth
// Heaven ({X}{G}, Instant): Heaven deals X damage to each creature with flying.
// Earth ({X}{R}{R}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Earth deals X damage to each creature without flying.
pub fn card() -> CardDefinition {
    let id = HEAVEN_EARTH;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Heaven", "{X}{G}").spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                amount: Amount::X,
            },
        ),
        CardDefinition::sorcery(id, "Earth", "{X}{R}{R}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                    amount: Amount::X,
                },
            ),
    )
}
