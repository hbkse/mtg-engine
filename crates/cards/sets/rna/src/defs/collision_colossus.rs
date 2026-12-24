use crate::ids::COLLISION_COLOSSUS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Collision // Colossus
// Collision ({1}{R/G}, Instant): Collision deals 6 damage to target creature with flying.
// Colossus ({R}{G}, Instant): Target creature gets +4/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    let id = COLLISION_COLOSSUS;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Collision", "{1}{R/G}").spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::damage(6, 0),
        ),
        CardDefinition::instant(id, "Colossus", "{R}{G}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 4, 2),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        ),
    )
}
