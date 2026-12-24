use crate::ids::TORRENT_OF_LAVA;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Torrent of Lava: Torrent of Lava deals X damage to each creature without flying.
// As long as Torrent of Lava is on the stack, each creature has "{T}: Prevent the next 1 damage that would be dealt to this creature by Torrent of Lava this turn."
pub fn card() -> CardDefinition {
    // Rule 113.6g: the ability it gives works while this spell is on the stack
    // (201.5a: it names the spell that gave it).
    CardDefinition::sorcery(TORRENT_OF_LAVA, "Torrent of Lava", "{X}{R}{R}")
        .with_ability(Ability::as_long_as(
            Condition::this_spell_on_the_stack(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::creature(),
                ability: Box::new(
                    Ability::activated(
                        vec![Cost::Tap],
                        vec![],
                        DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                            .next(Amount::Fixed(1))
                            .from(Objects::Matching(ObjectFilter::spell().granting_source()))
                            .effect(),
                    )
                    .with_text("{T}: Prevent the next 1 damage that would be dealt to this creature by Torrent of Lava this turn."),
                ),
            },
        ))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::X,
            },
        )
}
